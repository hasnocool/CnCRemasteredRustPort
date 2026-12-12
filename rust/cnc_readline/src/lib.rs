//! `READLINE.CPP` — the line reader both game DLLs share.
//!
//! Three functions, and all three exist to turn a byte stream into a trimmed
//! line of text:
//!
//! * `strtrimcpp` strips leading and trailing `isspace` characters in place;
//! * `Read_Line(Straw &)` pulls one byte at a time until `\n`, drops `\r`,
//!   clamps to `len`, then trims, and reports how many bytes survive;
//! * `Read_Line(FileClass &)` is the adapter that wraps the caller's file in a
//!   `FileStraw` and delegates to the stream overload.
//!
//! The translated body is `generated.rs`. cpp2rust cannot lay out the game's
//! virtual `Straw` / `FileClass` objects, so the two boundary types are ported
//! the way the rest of the migration does it: the *logic* is translated, and
//! the boundary is an explicit Rust abstraction. `GetSource` is the stream
//! boundary; `FileClass` is the file boundary, and `CallbackFile` adapts a
//! callback table to it so a C++ `FileClass` can drive the Rust port.
//!
//! The two details that are not obvious from the source, and that the
//! differential harness pins:
//!
//! * **EOF discards a partial line.** If `Get` comes up short after bytes were
//!   already buffered, the shipped code sets `buffer[0] = '\0'` and breaks, so a
//!   final line with no newline is lost and `Read_Line` answers 0 with `eof`
//!   true. The `eof` flag is only reached on a short read, never on `\n`.
//! * **A file is only closed if this call opened it.** `FileStraw` records
//!   `HasOpened` before testing `Is_Available` / `Open`, so even a failed open
//!   makes the destructor call `Close`; a file that was already open is left
//!   open.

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

pub use generated::{FileClass, FileStraw};

use std::ffi::{c_char, c_void};

/// Anything `Read_Line(Straw &)` can pull bytes from.
///
/// The C++ side is a `Straw` with a virtual `Get`; on this side it is one
/// method. `Source` implements it over a byte buffer and `FileStraw` implements
/// it over a `FileClass`.
pub unsafe trait GetSource {
    /// Fill `buffer` with at most `length` bytes; answer with the count.
    unsafe fn get(&mut self, buffer: *mut c_void, length: i32) -> i32;
}

unsafe impl<'a> GetSource for FileStraw<'a> {
    unsafe fn get(&mut self, buffer: *mut c_void, length: i32) -> i32 {
        unsafe { FileStraw::Get(self, buffer, length) }
    }
}

/// A byte buffer standing in for the game's `Straw` on the differential
/// harness's Rust side.
#[repr(C)]
pub struct Source {
    data: Vec<u8>,
    pos: usize,
}

impl Source {
    /// A source over `data`, not copied twice: the bytes move in.
    pub fn new(data: Vec<u8>) -> Self {
        Self { data, pos: 0 }
    }
}

unsafe impl GetSource for Source {
    unsafe fn get(&mut self, buffer: *mut c_void, length: i32) -> i32 {
        if buffer.is_null() || length <= 0 {
            return 0;
        }
        let remaining = self.data.len() - self.pos;
        let n = (length as usize).min(remaining);
        if n != 0 {
            unsafe {
                std::ptr::copy_nonoverlapping(
                    self.data.as_ptr().add(self.pos),
                    buffer.cast::<u8>(),
                    n,
                );
            }
            self.pos += n;
        }
        n as i32
    }
}

/// `strtrimcpp`: strip leading and trailing whitespace in place.
///
/// The buffer must be NUL-terminated. Answers the trimmed length, which is what
/// the shipped function computes with a final `strlen`.
///
/// # Safety
/// `buffer` must point at a NUL-terminated byte buffer, or be null.
pub unsafe fn strtrim(buffer: *mut c_char) -> i32 {
    if buffer.is_null() {
        return 0;
    }
    unsafe { generated::strtrimcpp_0(buffer) };
    unsafe { cnc_support::libcshim::cnc_strlen(buffer.cast_const()) as i32 }
}

/// `Read_Line(Straw &)`: one trimmed line from `source`.
///
/// `buffer` is the caller's storage and `len` its size. Returns the trimmed
/// length and whether the stream ended. `eof` is set only when a read comes up
/// short, which also throws away any partial line.
pub fn read_line(source: &mut dyn GetSource, buffer: &mut [u8]) -> (i32, bool) {
    if buffer.is_empty() {
        return (0, false);
    }
    let mut eof = false;
    let n = unsafe {
        generated::Read_Line_4(
            source as *mut (dyn GetSource + '_),
            buffer.as_mut_ptr().cast(),
            buffer.len() as i32,
            &mut eof,
        )
    };
    (n, eof)
}

/// `Read_Line(FileClass &)`: the same, reading through a `FileStraw`.
///
/// This is the translated adapter, including its scope-exit close.
pub fn read_line_file(file: &mut dyn FileClass, buffer: &mut [u8]) -> (i32, bool) {
    if buffer.is_empty() {
        return (0, false);
    }
    let mut eof = false;
    let n = unsafe {
        generated::Read_Line_3(
            file as *mut (dyn FileClass + '_),
            buffer.as_mut_ptr().cast(),
            buffer.len() as i32,
            &mut eof,
        )
    };
    (n, eof)
}

/// The `FileClass` methods `FileStraw` actually calls, as a C callback table.
///
/// A null function pointer behaves like a method that answers 0 / does nothing,
/// which is how a stub file can be driven from a test.
#[repr(C)]
pub struct FileClassCallbacks {
    pub ctx: *mut c_void,
    pub is_open: Option<unsafe extern "C" fn(ctx: *mut c_void) -> i32>,
    pub is_available: Option<unsafe extern "C" fn(ctx: *mut c_void, forced: i32) -> i32>,
    pub open: Option<unsafe extern "C" fn(ctx: *mut c_void, rights: i32) -> i32>,
    pub read: Option<unsafe extern "C" fn(ctx: *mut c_void, buffer: *mut c_void, size: i64) -> i64>,
    pub close: Option<unsafe extern "C" fn(ctx: *mut c_void)>,
}

/// A `FileClass` implemented over [`FileClassCallbacks`].
pub struct CallbackFile<'a> {
    cb: &'a FileClassCallbacks,
}

impl<'a> CallbackFile<'a> {
    /// Borrow a callback table as a file.
    pub fn new(cb: &'a FileClassCallbacks) -> Self {
        Self { cb }
    }
}

unsafe impl FileClass for CallbackFile<'_> {
    unsafe fn File_Name(&self) -> *const c_char {
        std::ptr::null()
    }

    unsafe fn Set_Name(&mut self, _filename: *const c_char) -> *const c_char {
        std::ptr::null()
    }

    unsafe fn Create(&mut self) -> i32 {
        0
    }

    unsafe fn Delete(&mut self) -> i32 {
        0
    }

    unsafe fn Is_Available(&mut self, forced: i32) -> i32 {
        match self.cb.is_available {
            Some(f) => unsafe { f(self.cb.ctx, forced) },
            None => 0,
        }
    }

    unsafe fn Is_Open(&self) -> i32 {
        match self.cb.is_open {
            Some(f) => unsafe { f(self.cb.ctx) },
            None => 0,
        }
    }

    unsafe fn Open_8(&mut self, _filename: *const c_char, _rights: i32) -> i32 {
        0
    }

    unsafe fn Open_9(&mut self, rights: i32) -> i32 {
        match self.cb.open {
            Some(f) => unsafe { f(self.cb.ctx, rights) },
            None => 0,
        }
    }

    unsafe fn Read(&mut self, buffer: *mut c_void, size: i32) -> i32 {
        match self.cb.read {
            Some(f) => unsafe { f(self.cb.ctx, buffer, size as i64) as i32 },
            None => 0,
        }
    }

    unsafe fn Seek(&mut self, _pos: i32, _dir: i32) -> i32 {
        0
    }

    unsafe fn Size(&mut self) -> i32 {
        0
    }

    unsafe fn Write(&mut self, _buffer: *const c_void, _size: i32) -> i32 {
        0
    }

    unsafe fn Close(&mut self) {
        if let Some(f) = self.cb.close {
            unsafe { f(self.cb.ctx) };
        }
    }

    unsafe fn Error(&mut self, _error: i32, _canretry: i32, _filename: *const c_char) {}
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// Allocate a memory-backed `Straw` over `length` bytes copied from `data`.
///
/// # Safety
/// `data` must point at `length` readable bytes, or be null with `length <= 0`.
#[no_mangle]
pub unsafe extern "C" fn cnc_readline_source_create(
    data: *const c_void,
    length: i32,
) -> *mut Source {
    let bytes = if data.is_null() || length <= 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(data.cast::<u8>(), length as usize) }.to_vec()
    };
    Box::into_raw(Box::new(Source::new(bytes)))
}

/// # Safety
/// `source` must come from `cnc_readline_source_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_readline_source_destroy(source: *mut Source) {
    if !source.is_null() {
        drop(unsafe { Box::from_raw(source) });
    }
}

/// `Read_Line(Straw &)` through a source this crate allocated.
///
/// # Safety
/// `source` must be live; `buffer` must hold `len` writable bytes; `eof` must be
/// writable or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_readline_read_line(
    source: *mut Source,
    buffer: *mut c_char,
    len: i32,
    eof: *mut i32,
) -> i32 {
    if source.is_null() {
        return 0;
    }
    let mut end = false;
    let n = unsafe {
        generated::Read_Line_4(source as *mut (dyn GetSource + '_), buffer, len, &mut end)
    };
    if !eof.is_null() {
        unsafe { *eof = i32::from(end) };
    }
    n
}

/// `Read_Line(FileClass &)` over a callback-backed file.
///
/// # Safety
/// `cb` must point at a valid table; `buffer` must hold `len` writable bytes;
/// `eof` must be writable or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_readline_read_line_file(
    cb: *const FileClassCallbacks,
    buffer: *mut c_char,
    len: i32,
    eof: *mut i32,
) -> i32 {
    if cb.is_null() {
        return 0;
    }
    let table = unsafe { &*cb };
    let mut file = CallbackFile::new(table);
    let mut end = false;
    let n = unsafe {
        generated::Read_Line_3(
            &mut file as *mut CallbackFile<'_> as *mut dyn FileClass,
            buffer,
            len,
            &mut end,
        )
    };
    if !eof.is_null() {
        unsafe { *eof = i32::from(end) };
    }
    n
}

/// `strtrimcpp`; answers the trimmed length.
///
/// # Safety
/// `buffer` must be NUL-terminated, or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_readline_strtrim(buffer: *mut c_char) -> i32 {
    unsafe { strtrim(buffer) }
}

#[test]
fn the_crate_is_wired() {
    let mut buf = b"  hello  \0".to_vec();
    assert_eq!(unsafe { strtrim(buf.as_mut_ptr().cast()) }, 5);
    assert_eq!(&buf[..6], b"hello\0");

    let mut source = Source::new(b"  row  \r\nnext\n".to_vec());
    let mut line = [0u8; 16];
    assert_eq!(read_line(&mut source, &mut line), (3, false));
    assert_eq!(&line[..4], b"row\0");
}
