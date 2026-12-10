//! `LZWEngine` plus `LZW_Compress` / `LZW_Uncompress` from
//! `REDALERT/LZW.CPP`, translated.
//!
//! The engine is the shipped 12-bit LZW: codes are `short`s (256 =
//! end-of-stream, 257 = first free dictionary code, 4095 = last), hashed
//! into a 5021-entry dictionary. The stream is those codes in host byte
//! order, written raw through a `BufferPipe`; `LZW_Compress` returns how
//! many bytes it put in the output buffer and `LZW_Uncompress` likewise.
//!
//! The closure is six translation units (`lzw.cpp`, `buff.cpp`,
//! `straw.cpp`, `pipe.cpp`, `xstraw.cpp`, `xpipe.cpp`); the file-backed
//! halves of `xstraw`/`xpipe` stay in the C++ core because they reach
//! `FileClass`.
//!
//! Shipped quirks the wrappers preserve, because the differential harness
//! compares every byte:
//!
//! * an output buffer smaller than the stream truncates the stream at the
//!   buffer size (`BufferPipe::Put` stops at `Size`); the return value is
//!   the truncated count;
//! * empty input compresses to the lone end-of-stream code, and
//!   uncompressing that stream yields one NUL byte (the first code read is
//!   emitted before the stream check), not zero bytes;
//! * a zero-length buffer is handed to the engine as a null pointer, which
//!   is what makes the empty cases above read as end-of-stream instead of
//!   reading past the caller's allocation.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    use cnc_support::libcshim::*;
    include!("generated.rs");
}

pub use generated::*;

/// Build a caller-owned `Buffer` over `ptr`/`len` (the shipped
/// `Buffer(void *, long)` constructor, which never owns the memory).
fn buffer_from(ptr: *mut c_void, len: usize) -> Buffer {
    let mut slot = std::mem::MaybeUninit::uninit();
    // SAFETY: `construct_1` writes every field of the `Buffer`.
    unsafe {
        Buffer::construct_1(slot.as_mut_ptr(), ptr, len as i64);
        slot.assume_init()
    }
}

/// The shipped input `Buffer` over `input`; empty input is a null buffer
/// of size 0 (see the module notes on the empty cases).
fn input_buffer(input: &[u8]) -> Buffer {
    let ptr = if input.is_empty() {
        std::ptr::null_mut()
    } else {
        input.as_ptr() as *mut c_void
    };
    buffer_from(ptr, input.len())
}

/// The shipped output `Buffer` over `output`; empty output is a null
/// buffer of size 0, so the engine writes nothing and returns 0.
fn output_buffer(output: &mut [u8]) -> Buffer {
    let ptr = if output.is_empty() {
        std::ptr::null_mut()
    } else {
        output.as_mut_ptr() as *mut c_void
    };
    buffer_from(ptr, output.len())
}

/// Compress `input` with the shipped engine (`LZW_Compress`), returning
/// the whole stream.
///
/// The stream is at most two bytes of output per input byte plus the
/// end-of-stream code: the engine emits at most one `short` code per
/// input byte consumed. Empty input yields the lone end-of-stream code.
pub fn compress(input: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; input.len().saturating_mul(2).saturating_add(4)];
    let written = compress_into(input, &mut out);
    out.truncate(written.max(0) as usize);
    out
}

/// Compress `input` into `output` (`LZW_Compress` over a `Buffer` pair),
/// returning the number of bytes written. A short `output` truncates the
/// stream, exactly as the shipped `BufferPipe` does.
pub fn compress_into(input: &[u8], output: &mut [u8]) -> i32 {
    let inbuf = input_buffer(input);
    let outbuf = output_buffer(output);
    // SAFETY: both buffers borrow live slices for the duration of the call.
    unsafe { generated::LZW_Compress(&inbuf, &outbuf) }
}

/// Uncompress `input` into `output` (`LZW_Uncompress` over a `Buffer`
/// pair), returning the number of bytes written. A short `output`
/// truncates the result, exactly as the shipped `BufferPipe` does.
pub fn uncompress(input: &[u8], output: &mut [u8]) -> i32 {
    let inbuf = input_buffer(input);
    let outbuf = output_buffer(output);
    // SAFETY: both buffers borrow live slices for the duration of the call.
    unsafe { generated::LZW_Uncompress(&inbuf, &outbuf) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the hybrid build.
//
// The differential harness owns its buffers on the C++ side and hands the
// Rust side the same bytes. Both functions return the engine's byte count,
// or -1 for a negative length or a null pointer paired with a positive
// length. A zero length is handed to the engine as a null buffer (see the
// module notes), so the pointer is not dereferenced in that case.
// ---------------------------------------------------------------------------

/// `LZW_Compress` over caller-owned buffers.
///
/// # Safety
/// `in_ptr` must be readable for `in_len` bytes (when positive) and
/// `out_ptr` writable for `out_len` bytes (when positive).
#[no_mangle]
pub unsafe extern "C" fn cnc_lzw_compress(
    in_ptr: *const c_void,
    in_len: i32,
    out_ptr: *mut c_void,
    out_len: i32,
) -> i32 {
    if in_len.is_negative() || out_len.is_negative() {
        return -1;
    }
    if in_len > 0 && in_ptr.is_null() {
        return -1;
    }
    if out_len > 0 && out_ptr.is_null() {
        return -1;
    }
    // SAFETY: lengths and nulls checked above; a zero length never
    // dereferences its pointer.
    let input: &[u8] = if in_len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(in_ptr as *const u8, in_len as usize) }
    };
    let output: &mut [u8] = if out_len == 0 {
        &mut []
    } else {
        unsafe { std::slice::from_raw_parts_mut(out_ptr as *mut u8, out_len as usize) }
    };
    compress_into(input, output)
}

/// `LZW_Uncompress` over caller-owned buffers.
///
/// # Safety
/// `in_ptr` must be readable for `in_len` bytes (when positive) and
/// `out_ptr` writable for `out_len` bytes (when positive).
#[no_mangle]
pub unsafe extern "C" fn cnc_lzw_uncompress(
    in_ptr: *const c_void,
    in_len: i32,
    out_ptr: *mut c_void,
    out_len: i32,
) -> i32 {
    if in_len.is_negative() || out_len.is_negative() {
        return -1;
    }
    if in_len > 0 && in_ptr.is_null() {
        return -1;
    }
    if out_len > 0 && out_ptr.is_null() {
        return -1;
    }
    let input: &[u8] = if in_len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(in_ptr as *const u8, in_len as usize) }
    };
    let output: &mut [u8] = if out_len == 0 {
        &mut []
    } else {
        unsafe { std::slice::from_raw_parts_mut(out_ptr as *mut u8, out_len as usize) }
    };
    uncompress(input, output)
}
